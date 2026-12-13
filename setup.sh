#!/bin/bash

export FS_ACTIVE_DOMAIN=1

IP_ADDR=137.220.37.143
PROXY_IP_ADDR=${IP_ADDR}
REGISTER_IP_ADDR=${IP_ADDR}
CMD=./target/debug/jing

#add domain and users
$CMD domain add --name $IP_ADDR
$CMD domain add --name pbx.telman.me
$CMD user add  -u 1000
$CMD user add  -u 1001

#add gateways
$CMD gateway add --name kamailio_1001 --profile 2 --password 0z1*7CSUOj96nV5 --proxy $PROXY_IP_ADDR --register $REGISTER_IP_ADDR --username 1001
$CMD gateway add --name kamailio_1002 --profile 2 --password j1U4NyRN6LtTGzp --proxy $PROXY_IP_ADDR --register $REGISTER_IP_ADDR --username 1002

#add outbound route
$CMD route out add --condition "(1\d{10})" --gateway-id 1 --priority 100

#add inbound route
$CMD route in add --condition 1002 --context public --dest-extension 1000

#add ringgroup
$CMD rg add --group-id 6000 --name "ringgroup_1"
$CMD rg member add --group 1 --user 1
$CMD rg member add --group 1 --user 2

$CMD ivr add  --exten 8000 --name martin_test
$CMD ivr entry add --digits 1 --ivr-id 1 --dest-exten 1000

$CMD recording import --path ivr/ivr-that_was_an_invalid_entry.wav
$CMD recording import --path voicemail/vm-goodbye.wav
$CMD recording add --name ttt.wav --path sounds/play-profiles.mp3 --desc "test"
$CMD announcement add --exten 3000 --name test --recording-id 1

#add conference
$CMD conference add --name test --exten 4000 --conference-profile-id 1 --description "test"

#add queue
$CMD queue add --exten 5002 --name test@internal
$CMD agent add  --name test --user-id 1
$CMD tier add --agent-id 1 --queue-id 1 --level 1 --position 1

export FS_ACTIVE_DOMAIN=2
$CMD user add -u 2000
$CMD user add -u 2001
