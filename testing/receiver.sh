#!/bin/bash

# packet loss setup
if ! [[ -z "${PACKET_LOSS}" ]]
then
    echo "applying ${PACKET_LOSS}% packet loss"
    tc qdisc add dev eth0 root netem loss ${PACKET_LOSS}%
fi

# dget setup
rm nasa_artemis_2_liftoff.mp4

echo "register ls";
dget register ls

# script arguments are passed on to `dget transfer`
if [ "$#" -gt 0 ]; then
    echo "transfer"
    dget transfer "$@"
fi

echo "service run"
dget service run
