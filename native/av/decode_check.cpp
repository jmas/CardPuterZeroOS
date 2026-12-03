// Host checks for decode.cpp's readers of files from elsewhere: a crafted
// EXIF and a huge picture, and a view of odd width. `make check` builds
// and runs them.
#include "decode.cpp"

#include <cstdio>
#include <cstdlib>

namespace {

int failed = 0;

void expect(bool ok, const char *what)
{
    std::printf("%s %s\n", ok ? "ok  " : "FAIL", what);
    failed += !ok;
}

// An APP1 whose IFD1 points the thumbnail at 0xfffffff0 for 32 bytes: the
// 32-bit sum wraps to 16, inside the segment.
std::vector<uint8_t> wrappingExif()
{
    std::vector<uint8_t> b = {0xff, 0xd8, 0xff, 0xe1, 0x00, 0x40, 'E', 'x', 'i', 'f', 0, 0};
    const uint8_t tiff[] = {'I',  'I',  42,   0,    8,    0,    0,    0,    0, 0, 14, 0, 0, 0,
                            2,    0,    0x01, 0x02, 4,    0,    1,    0,    0, 0, 0xf0, 0xff,
                            0xff, 0xff, 0x02, 0x02, 4,    0,    1,    0,    0, 0, 0x20, 0,
                            0,    0,    0,    0,    0,    0};
    b.insert(b.end(), tiff, tiff + sizeof tiff);
    b.resize(200, 0);
    return b;
}

// A real 8x8 JPEG whose frame header then claims 60000x60000.
std::string hugeJpeg()
{
    jpeg_compress_struct c;
    jpeg_error_mgr e;
    c.err = jpeg_std_error(&e);
    jpeg_create_compress(&c);
    unsigned char *mem = nullptr;
    unsigned long n = 0;
    jpeg_mem_dest(&c, &mem, &n);
    c.image_width = c.image_height = 8;
    c.input_components = 1;
    c.in_color_space = JCS_GRAYSCALE;
    jpeg_set_defaults(&c);
    jpeg_start_compress(&c, TRUE);
    uint8_t row[8] = {};
    for (int y = 0; y < 8; y++) {
        JSAMPROW r = row;
        jpeg_write_scanlines(&c, &r, 1);
    }
    jpeg_finish_compress(&c);
    jpeg_destroy_compress(&c);
    for (unsigned long i = 0; i + 8 < n; i++)
        if (mem[i] == 0xff && mem[i + 1] == 0xc0) {
            mem[i + 5] = mem[i + 7] = 60000 >> 8;
            mem[i + 6] = mem[i + 8] = 60000 & 0xff;
            break;
        }
    std::string path = std::string(std::getenv("TMPDIR") ? std::getenv("TMPDIR") : "/tmp") +
                       "/gh0st-decode-huge.jpg";
    FILE *f = std::fopen(path.c_str(), "wb");
    std::fwrite(mem, 1, n, f);
    std::fclose(f);
    std::free(mem);
    return path;
}

// A 5x2 grey picture in 4:2:0: an odd width has three chroma samples a
// row, and the last column reads the third.
void oddWidth()
{
    const uint8_t y[10] = {128, 128, 128, 128, 128, 128, 128, 128, 128, 128};
    const uint8_t uv[3] = {128, 128, 128};
    gh0st::View v{gh0st::View::YUV420, 5, 2, {y, uv, uv}, {5, 3, 3}, false};
    uint16_t out[10];
    gh0st::viewTo565(v, 5, 2, out);
    expect(out[4] == gh0st::yuv565(128, 128, 128) && out[9] == out[0],
           "an odd width's last column keeps its colour");
}

// The two pixels of a YUYV pair share its U and V, as a webcam sends it.
void yuyv()
{
    const uint8_t row[4] = {100, 90, 100, 200};
    gh0st::View v{gh0st::View::YUYV, 2, 1, {row, nullptr, nullptr}, {4, 0, 0}, false};
    uint16_t out[2];
    gh0st::viewTo565(v, 2, 1, out);
    expect(out[0] == gh0st::yuv565(100, 90, 200) && out[1] == out[0],
           "YUYV reads its pair's colour");
}

// A solid red 8x8 JPEG, as a UVC camera's MJPEG mode sends one.
std::vector<uint8_t> tinyJpeg()
{
    jpeg_compress_struct c;
    jpeg_error_mgr e;
    c.err = jpeg_std_error(&e);
    jpeg_create_compress(&c);
    unsigned char *mem = nullptr;
    unsigned long n = 0;
    jpeg_mem_dest(&c, &mem, &n);
    c.image_width = c.image_height = 8;
    c.input_components = 3;
    c.in_color_space = JCS_RGB;
    jpeg_set_defaults(&c);
    jpeg_start_compress(&c, TRUE);
    uint8_t row[8 * 3];
    for (int x = 0; x < 8; x++) {
        row[x * 3] = 200;
        row[x * 3 + 1] = 40;
        row[x * 3 + 2] = 40;
    }
    for (int y = 0; y < 8; y++) {
        JSAMPROW r = row;
        jpeg_write_scanlines(&c, &r, 1);
    }
    jpeg_finish_compress(&c);
    jpeg_destroy_compress(&c);
    std::vector<uint8_t> out(mem, mem + n);
    std::free(mem);
    return out;
}

void mjpeg()
{
    std::vector<uint8_t> jpeg = tinyJpeg();
    gh0st::View v{gh0st::View::MJPEG, 8, 8, {jpeg.data(), nullptr, nullptr}, {0, 0, 0}, false,
                  jpeg.size()};
    uint16_t out[4] = {};
    gh0st::viewTo565(v, 2, 2, out);
    int r = (out[0] >> 11) & 31, g = (out[0] >> 5) & 63, b = out[0] & 31;
    expect(r > 20 && g < 20 && b < 20, "an MJPEG frame decodes");
}

} // namespace

int main()
{
    oddWidth();
    yuyv();
    mjpeg();
    std::vector<uint8_t> b = wrappingExif();
    FILE *f = std::tmpfile();
    std::fwrite(b.data(), 1, b.size(), f);
    std::rewind(f);
    std::vector<uint8_t> jpg;
    expect(!gh0st::exifThumb(f, jpg), "a thumbnail offset that wraps is refused");
    std::fclose(f);

    std::string path = hugeJpeg();
    std::vector<uint16_t> out;
    expect(!gh0st::jpegTo565(path, 320, 170, 1, 0.5f, 0.5f, out), "a 3.6 GP picture is skipped");
    std::remove(path.c_str());
    return failed ? 1 : 0;
}
