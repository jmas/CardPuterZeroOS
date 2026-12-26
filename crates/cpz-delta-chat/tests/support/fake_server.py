#!/usr/bin/env python3
"""A stand-in for deltachat-rpc-server for host tests. Speaks one JSON-RPC
line at a time on stdin/stdout and logs every request beside itself."""
import json
import os
import struct
import sys
import time
import zlib

SCENARIO = "__SCENARIO__"
slow_send = SCENARIO == "slow_send"
slow_send = slow_send
LOG = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                   os.path.basename(__file__) + ".log")
AVATAR = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                      "alice-avatar.png")
with open(AVATAR, "wb") as _f:
    _w = _h = 32
    _rows = bytearray()
    for _y in range(_h):
        _rows.append(0)
        for _x in range(_w):
            if (_x - 16) ** 2 + (_y - 16) ** 2 <= 100:
                _rows.extend((245, 190, 70))
            else:
                _rows.extend((60 + _x * 4, 90 + _y * 4, 200 - _x * 2))
    def _chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data
                + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff))
    _f.write(b"\x89PNG\r\n\x1a\n"
             + _chunk(b"IHDR", struct.pack(">IIBBBBB", _w, _h, 8, 2, 0, 0, 0))
             + _chunk(b"IDAT", zlib.compress(bytes(_rows)))
             + _chunk(b"IEND", b""))

lock = None
accounts = [] if SCENARIO == "fresh" else [1]
configured_ids = set() if SCENARIO in ("unconfigured", "fresh") else {1}
addrs = {1: "me@example.org"}
selected_account = accounts[0] if accounts else None
next_contact = 100
next_chat = 20
next_msg = 100
events = []
event_waiter = None
reaction_sent = False
chats = {}
messages = {}
ghost_reactions = {}
profile = {"displayname": "Me", "selfavatar": None}


def log(method, params):
    try:
        with open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps({"method": method, "params": params},
                               separators=(",", ":")) + "\n")
    except OSError:
        pass


def write(obj):
    sys.stdout.write(json.dumps(obj, separators=(",", ":")) + "\n")
    sys.stdout.flush()


def reply(req_id, result):
    write({"jsonrpc": "2.0", "id": req_id, "result": result})


def error(req_id, message):
    write({"jsonrpc": "2.0", "id": req_id,
           "error": {"code": -1, "message": message}})


def emit(kind, **fields):
    global event_waiter
    envelope = {"contextId": 1, "event": {"kind": kind, **fields}}
    if event_waiter is not None:
        wid = event_waiter
        event_waiter = None
        reply(wid, envelope)
    else:
        events.append(envelope)


def sender(name="Alice", address="alice@example.org"):
    return {"address": address, "authName": "", "color": "#347700",
            "displayName": name, "freshness": "Normal", "id": 10,
            "isBlocked": False, "isBot": False, "lastSeen": 0,
            "name": name, "status": ""}


def make_message(mid, chat, from_id, text, timestamp, info=False,
                 view="Text", error_text=None, who=None,
                 file_name=None, file_path=None, download_state="Done",
                 state=26, reactions=None):
    return {
        "kind": "message",
        "id": mid, "chatId": chat, "fromId": from_id,
        "quote": None, "parentId": None, "text": text,
        "isEdited": False, "hasLocation": False, "hasHtml": False,
        "viewType": view, "state": state, "error": error_text,
        "timestamp": timestamp, "sortTimestamp": timestamp,
        "receivedTimestamp": timestamp, "hasDeviatingTimestamp": False,
        "subject": "", "isInfo": info, "isForwarded": False, "isBot": False,
        "systemMessageType": "Unknown", "infoContactId": None,
        "duration": 0, "dimensionsHeight": 0, "dimensionsWidth": 0,
        "overrideSenderName": None,
        "sender": who or sender(),
        "file": file_path, "fileMime": None, "fileBytes": 0,
        "fileName": file_name, "webxdcHref": None,
        "downloadState": download_state, "originalMsgId": None,
        "savedMessageId": None, "isPinned": False, "reactions": reactions,
        "vcardContact": None,
    }


def seed():
    chats[10] = {
        "kind": "ChatListItem", "id": 10, "name": "Alice",
        "profileImage": AVATAR, "avatarPath": AVATAR,
        "dmChatContact": 10,
        "color": "#00347700", "chatType": "Single",
        "summaryText1": "", "summaryText2": "See you at 6 👋",
        "summaryStatus": 0, "freshMessageCounter": 2,
        "isContactRequest": False, "isGroup": False,
        "isArchived": False, "isMuted": False, "isPinned": False,
    }
    chats[11] = {
        "kind": "ChatListItem", "id": 11, "name": "Team",
        "dmChatContact": None,
        "color": "#00716700", "chatType": "Group",
        "summaryText1": "Bob:", "summaryText2": "Done",
        "summaryStatus": 0, "freshMessageCounter": 0,
        "isContactRequest": False, "isGroup": True,
        "isArchived": False, "isMuted": False, "isPinned": False,
    }
    messages[10] = [
        make_message(1, 10, 10, "Hello there", 1700000000),
        make_message(2, 10, 1, "Hi Alice", 1700000060),
        make_message(3, 10, 1, "Alice joined.", 1700000080, info=True),
        make_message(4, 10, 10,
                     "A long message with enough words to wrap onto a second "
                     "line in the chat view and maybe a third one too, so the "
                     "scrollbar has something to show. 😀👍", 1700000120,
                     reactions={"reactionsByContact": {"10": ["❤"]},
                                "reactions": [{"emoji": "❤", "count": 1,
                                               "isFromSelf": False}]}),
        make_message(6, 10, 10, "", 1700000130, view="File",
                     file_name="report.txt", file_path="/tmp/fake/report.txt"),
    ]
    messages[11] = [
        make_message(5, 11, 10, "Works", 1700000200,
                     who=sender("Bob", "bob@example.org")),
        make_message(7, 11, 10, "", 1700000210, view="Image",
                     who=sender("Bob", "bob@example.org"),
                     file_name="photo.png", download_state="Available"),
    ]


if SCENARIO in ("ready", "slow_send", "incoming", "reaction", "reaction_send"):
    seed()
elif SCENARIO in ("stuck", "stuck_reaction"):
    seed()
    messages[10].append(
        make_message(8, 10, 1, "", 1700000500, view="File",
                     file_name="big.flac", file_path="/tmp/fake/big.flac",
                     who=sender("Me", "me@example.org"), state=20))

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        req = json.loads(line)
    except Exception:
        continue
    method = req.get("method", "")
    params = req.get("params", [])
    rid = req.get("id")
    log(method, params)

    if method == "get_all_account_ids":
        reply(rid, accounts)
    elif method == "get_selected_account_id":
        reply(rid, selected_account)
    elif method == "add_account":
        global next_account
        if not accounts:
            aid = 1
        else:
            aid = max(accounts) + 1
        accounts.append(aid)
        addrs[aid] = f"account{aid}@example.org"
        selected_account = aid
        reply(rid, aid)
    elif method == "get_all_accounts":
        out = []
        for aid in accounts:
            if aid in configured_ids:
                out.append({
                    "kind": "Configured", "id": aid,
                    "displayName": profile.get("displayname") if aid == 1 else f"Account {aid}",
                    "profileImage": None, "color": "#347700",
                    "privateTag": None,
                })
            else:
                out.append({"kind": "Unconfigured", "id": aid})
        reply(rid, out)
    elif method == "select_account":
        selected_account = params[0]
        reply(rid, None)
    elif method == "remove_account":
        aid = params[0]
        accounts[:] = [a for a in accounts if a != aid]
        configured_ids.discard(aid)
        addrs.pop(aid, None)
        selected_account = accounts[0] if accounts else None
        reply(rid, None)
    elif method == "is_configured":
        reply(rid, params[0] in configured_ids)
    elif method == "init_transports":
        configured_ids.add(params[0])
        if params[0] not in accounts:
            accounts.append(params[0])
        addrs.setdefault(params[0], f"account{params[0]}@example.org")
        reply(rid, None)
    elif method == "add_or_update_transport":
        aid = params[0]
        param = params[1] if len(params) > 1 else {}
        if "bad" in str(param.get("addr", "")) or param.get("password") == "bad":
            error(rid, "Error:\n\n“Login failed.”")
        else:
            configured_ids.add(aid)
            if isinstance(param, dict) and param.get("addr"):
                addrs[aid] = param["addr"]
            reply(rid, None)
    elif method == "list_transports":
        aid = params[0]
        reply(rid, [{"addr": addrs.get(aid, f"account{aid}@example.org"), "password": ""}])
    elif method == "start_io" or method == "stop_io" \
            or method == "marknoticed_chat" \
            or method == "marknoticed_all_chats" or method == "markseen_msgs" \
            or method == "maybe_network" or method == "add_contact_to_chat":
        reply(rid, None)
        if method == "add_contact_to_chat":
            emit("ChatModified", chatId=params[1])
    elif method == "get_connectivity":
        reply(rid, 4000)
    elif method == "get_contact":
        cid = params[1]
        if cid == 10:
            reply(rid, {
                "address": "alice@example.org", "color": "#00347700",
                "authName": "", "status": "See you at six",
                "displayName": "Alice", "id": 10, "name": "Alice",
                "profileImage": AVATAR, "isBlocked": False,
                "lastSeen": 1798300000, "freshness": "RecentlySeen",
                "isBot": False,
            })
        else:
            error(rid, "Contact not found")
    elif method == "get_chat_contacts":
        chat = params[1]
        if chat == 10:
            reply(rid, [10])
        elif chat == 11:
            reply(rid, [1, 10])
        else:
            reply(rid, [])
    elif method == "get_config":
        reply(rid, profile.get(params[1]))
    elif method == "set_config":
        profile[params[1]] = params[2] if len(params) > 2 else None
        reply(rid, None)
    elif method == "get_chat_securejoin_qr_code":
        reply(rid, "https://i.delta.chat/#invite-code-example")
    elif method == "get_chatlist_entries":
        reply(rid, list(chats.keys()))
    elif method == "get_chatlist_items_by_entries":
        wanted = params[1] if len(params) > 1 else []
        reply(rid, {str(i): chats[i] for i in wanted if i in chats})
    elif method == "get_message_ids":
        chat = params[1]
        reply(rid, [m["id"] for m in messages.get(chat, [])])
    elif method == "get_messages":
        wanted = params[1] if len(params) > 1 else []
        out = {}
        for cid, ms in messages.items():
            for m in ms:
                if m["id"] in wanted:
                    out[str(m["id"])] = m
        reply(rid, out)
        if SCENARIO == "reaction" and not reaction_sent:
            reaction_sent = True
            for m in messages.get(10, []):
                if m["id"] == 2:
                    m["reactions"] = {
                        "reactionsByContact": {"10": ["👍"]},
                        "reactions": [{"emoji": "👍", "count": 1,
                                       "isFromSelf": False}],
                    }
            emit("ReactionsChanged", chatId=10, msgId=2,
                 contactId=10, reaction="👍")
    elif method == "send_reaction":
        mid = params[1]
        reaction = " ".join(params[2] if len(params) > 2 else [])
        for ms in messages.values():
            for m in ms:
                if m["id"] == mid:
                    if reaction:
                        m["reactions"] = {
                            "reactionsByContact": {"1": [reaction]},
                            "reactions": [{"emoji": reaction, "count": 1,
                                           "isFromSelf": True}],
                        }
                    else:
                        m["reactions"] = None
        reply(rid, mid)
        emit("ReactionsChanged", chatId=10, msgId=mid,
             contactId=1, reaction=reaction)
    elif method == "misc_send_text_message":
        chat = params[1]
        text = params[2]
        mid = next_msg
        next_msg += 1
        messages.setdefault(chat, []).append(
            make_message(mid, chat, 1, text, int(time.time()),
                         who=sender("Me", "me@example.org")))
        reply(rid, mid)
        emit("MsgsChanged", chatId=chat, msgId=mid)
        if SCENARIO == "incoming":
            emit("IncomingMsg", chatId=11, msgId=5)
    elif method == "get_message_notification_info":
        mid = params[1]
        found = None
        for cid, ms in messages.items():
            for m in ms:
                if m["id"] == mid:
                    found = (cid, m)
                    break
            if found:
                break
        if not found:
            error(rid, "Message does not exist")
        else:
            cid, m = found
            name = chats.get(cid, {}).get("name", "Chat")
            who = m.get("sender", {}).get("displayName", "")
            text = m.get("text") or m.get("fileName") or "New message"
            reply(rid, {
                "id": mid, "chatId": cid, "accountId": 1,
                "image": None, "imageMimeType": None,
                "chatName": name, "chatProfileImage": None,
                "summaryPrefix": "" if m.get("fromId") == 1 else who,
                "summaryText": text,
            })
    elif method == "misc_send_msg":
        if slow_send:
            time.sleep(1)
        chat = params[1]
        text = params[2] or ""
        path = params[3]
        name = params[4] or "file"
        mid = next_msg
        next_msg += 1
        msg = make_message(mid, chat, 1, text, int(time.time()),
                           view="File" if path else "Text",
                           file_name=name if path else None,
                           file_path=path,
                           who=sender("Me", "me@example.org"))
        messages.setdefault(chat, []).append(msg)
        reply(rid, [mid, msg])
        emit("MsgsChanged", chatId=chat, msgId=mid)
    elif method == "delete_messages":
        wanted = set(params[1] if len(params) > 1 else [])
        for cid in list(messages):
            messages[cid] = [m for m in messages[cid] if m["id"] not in wanted]
        reply(rid, None)
        emit("MsgsChanged", chatId=0, msgId=0)
        if SCENARIO == "stuck_reaction" and 8 in wanted:
            ghost_reactions["8"] = {
                "reactionsByContact": {"10": ["👍"]},
                "reactions": [{"emoji": "👍", "count": 1,
                               "isFromSelf": False}],
            }
            emit("ReactionsChanged", chatId=10, msgId=8, contactId=10,
                 reaction="👍")
    elif method == "get_message_reactions":
        mid = params[1]
        found = ghost_reactions.get(str(mid))
        for ms in messages.values():
            for m in ms:
                if m["id"] == mid:
                    found = m.get("reactions")
        reply(rid, found)
    elif method == "save_msg_file":
        path = params[2]
        with open(path, "wb") as f:
            f.write(b"file-content\n")
        reply(rid, None)
    elif method == "download_full_message":
        mid = params[1]
        for ms in messages.values():
            for m in ms:
                if m["id"] == mid:
                    m["downloadState"] = "Done"
        reply(rid, None)
        emit("MsgsChanged", chatId=0, msgId=mid)
    elif method == "create_contact":
        email = params[1]
        if "@" not in email:
            error(rid, "Missing email address.")
        else:
            cid = next_contact
            next_contact += 1
            reply(rid, cid)
    elif method == "create_chat_by_contact_id":
        cid = next_chat
        next_chat += 1
        chats[cid] = {
            "kind": "ChatListItem", "id": cid, "name": "Bob",
            "color": "#000078b8", "chatType": "Single",
            "summaryText1": "", "summaryText2": "No messages.",
            "summaryStatus": 0, "freshMessageCounter": 0,
            "isContactRequest": False, "isGroup": False,
            "isArchived": False, "isMuted": False, "isPinned": False,
        }
        messages[cid] = []
        reply(rid, cid)
        emit("ChatlistChanged")
    elif method == "create_group_chat":
        name = params[1]
        cid = next_chat
        next_chat += 1
        chats[cid] = {
            "kind": "ChatListItem", "id": cid, "name": name,
            "color": "#00716700", "chatType": "Group",
            "summaryText1": "", "summaryText2": "No messages.",
            "summaryStatus": 0, "freshMessageCounter": 0,
            "isContactRequest": False, "isGroup": True,
            "isArchived": False, "isMuted": False, "isPinned": False,
        }
        messages[cid] = []
        reply(rid, cid)
        emit("ChatlistChanged")
    elif method == "check_qr":
        qr = params[1]
        if qr.startswith("https://i.delta.chat/#valid"):
            reply(rid, {"kind": "askVerifyGroup", "authcode": "a",
                        "contact_id": 10, "fingerprint": "f", "grpid": "g",
                        "grpname": "Team", "invitenumber": "1",
                        "is_v3": True})
        else:
            reply(rid, {"kind": "text", "text": qr})
    elif method == "secure_join":
        cid = next_chat
        next_chat += 1
        chats[cid] = {
            "kind": "ChatListItem", "id": cid, "name": "Team",
            "color": "#00716700", "chatType": "Group",
            "summaryText1": "", "summaryText2": "No messages.",
            "summaryStatus": 0, "freshMessageCounter": 0,
            "isContactRequest": False, "isGroup": True,
            "isArchived": False, "isMuted": False, "isPinned": False,
        }
        messages[cid] = []
        reply(rid, cid)
        emit("ChatlistChanged")
    elif method in ("delete_chat", "leave_group"):
        chat = params[1]
        chats.pop(chat, None)
        messages.pop(chat, None)
        reply(rid, None)
        emit("ChatlistChanged")
    elif method == "get_next_event":
        if events:
            reply(rid, events.pop(0))
        else:
            event_waiter = rid
    else:
        reply(rid, None)
