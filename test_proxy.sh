#!/bin/bash

# GitHub 代理服务器测试脚本

PORT=${1:-3000}

echo "========================================"
echo "测试 GitHub 代理服务器（端口: $PORT）"
echo "========================================"
echo ""

# 测试 1: 路径式代理
echo "测试 1: 路径式代理"
echo "请求: http://localhost:$PORT/BlueSkyXN/AdGuardHomeRules/master/all.txt"
curl -s "http://localhost:$PORT/BlueSkyXN/AdGuardHomeRules/master/all.txt" | head -5
echo ""
echo "----------------------------------------"
echo ""

# 测试 2: 查询参数式代理
echo "测试 2: 查询参数式代理"
echo "请求: http://localhost:$PORT/github?url=..."
curl -s "http://localhost:$PORT/github?url=https://raw.githubusercontent.com/BlueSkyXN/AdGuardHomeRules/master/all.txt" | head -5
echo ""
echo "----------------------------------------"
echo ""

echo "✓ 测试完成"
echo ""
echo "使用方法："
echo "  ./test_proxy.sh        # 测试默认端口 3000"
echo "  ./test_proxy.sh 8080   # 测试指定端口 8080"
