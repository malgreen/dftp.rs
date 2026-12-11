start_time = 0

N_receivers = 10
end_times = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0
]

buf = 0
for time in end_times:
    buf += time

average_time = (buf // N_receivers) - start_time
print("average time: " + str(average_time) + " seconds")
