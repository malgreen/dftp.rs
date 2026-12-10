import csv
import os
from os.path import dirname

import matplotlib.pyplot as plt

plt.rcParams["svg.fonttype"] = "none"
plt.rcParams["font.family"] = "Libertinus Serif"
plt.rcParams["font.size"] = 14

data_path = dirname(dirname(__file__)) + os.sep + "data"
graphs_path = dirname(dirname(__file__)) + os.sep + "graphs"
csv_files = os.listdir(data_path)

for file_name in csv_files:
    if not file_name.endswith("-bytes.csv"):
        continue
    x_label: str = "unassigned"
    y_label: str = "Transferred (bytes)"
    x_values: list[str] = []

    total_values: list[int] = []
    overhead_values: list[int] = []

    with open(data_path + os.sep + file_name) as csv_file:
        first = True
        for line in csv.reader(csv_file):
            if first == True:
                x_label = line[0]
                first = False
            else:
                x_values.append(line[0])
                total_values.append(int(line[1]))
                overhead_values.append(int(line[2]))

    fig = plt.figure(figsize=(10, 5))
    axes = fig.add_axes((0.1, 0.1, 0.75, 0.75))
    axes.set_xlabel(x_label)
    axes.set_ylabel(y_label)
    axes.plot(x_values, total_values, color="black")
    axes.plot(x_values, overhead_values, color="black", linestyle="dotted")
    axes.legend(labels=("Total", "Overhead"))
    fig.savefig(
        graphs_path + os.sep + file_name.removesuffix(".csv") + ".svg",
        bbox_inches="tight",
    )
    plt.close(fig)
