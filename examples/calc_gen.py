"""
加减计算器源码生成器。
"""

from pathlib import Path

PLUS = 43
NEW_LINE = ["PUSH 10", "CALL PRINTCH"]
BANNER = "Add/Sub Calculator."


def build_program():
    lines = []

    for char in BANNER:
        lines += [f"PUSH {ord(char)}", "CALL PRINTCH"]
    lines += NEW_LINE
    lines.append("")

    # CMP 比较栈顶 43 与次顶 operator；相等时压 0，JNZ 不跳 -> 加法。
    preamble = [
        "CALL GETNUM",
        "CALL GETCHAR",
        "COPY",
        f"PUSH {PLUS}",
        "CMP",
        "JNZ {sub_line}",  # 目标行稍后回填
    ]

    add_block = [
        "REMOVE",
        "CALL GETNUM",
        "ADD",
        "CALL PRINTNUM",
        *NEW_LINE,
        "EXIT",
    ]

    # MINUS 目前是“栈顶 - 次顶”，先 PUSH 0 把第二个操作数取反，
    # 再 ADD，得到 first - second。
    sub_block = [
        "REMOVE",
        "CALL GETNUM",
        "PUSH 0",
        "MINUS",
        "ADD",
        "CALL PRINTNUM",
        *NEW_LINE,
        "EXIT",
    ]

    add_start = len(lines) + len(preamble)
    sub_start = add_start + len(add_block) + 1  # +1 是中间的空行
    preamble[-1] = f"JNZ {sub_start + 1}"  # 1-based 行号

    lines += preamble + add_block + [""] + sub_block
    return lines


def main():
    lines = build_program()
    output = Path(__file__).resolve().with_name("calc")
    with open(output, "w") as f:
        f.write("\n".join(lines))
        f.write("\n")


if __name__ == "__main__":
    main()
