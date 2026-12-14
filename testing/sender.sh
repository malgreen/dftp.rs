#!/bin/bash

# packet loss setup
if ! [[ -z "${PACKET_LOSS}" ]]
then
    echo "applying ${PACKET_LOSS}% packet loss"
    tc qdisc add dev eth0 root netem loss ${PACKET_LOSS}%
fi

# dget setup
echo "register add"
dget register add -p nasa_artemis_2_liftoff.mp4

echo "register ls"
dget register ls

echo "service run"
dget service run
