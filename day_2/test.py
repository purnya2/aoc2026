with open("input.txt") as f:
    for line in f:
        line = line.strip()
        NF: int = len(line)
        p = s = m = 0
        for char in line:
            k = "rvbgyo".find(char)
            s += (k - p + 6) % 6
            if k > m:
                m = k
            p = k
        print(f"Part 1: {6 * NF - s}")
        print(f"Part 2: {6 * NF - m}")
