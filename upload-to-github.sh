#!/bin/bash

echo "========================================"
echo "Uploading to GitHub"
echo "========================================"
echo ""

# Check if git is installed
if ! command -v git &> /dev/null; then
    echo "ERROR: Git is not installed!"
    echo "Please install Git first."
    exit 1
fi

echo "[1/6] Initializing Git repository..."
git init

echo ""
echo "[2/6] Adding all files..."
git add .

echo ""
echo "[3/6] Creating initial commit..."
git commit -m "Initial commit: GoQuant Position System - Solana Perpetual DEX Trading Platform"

echo ""
echo "[4/6] Renaming branch to main..."
git branch -M main

echo ""
echo "[5/6] Adding remote repository..."
git remote remove origin 2>/dev/null
git remote add origin https://github.com/devloperds/pos-man-assess.git

echo ""
echo "[6/6] Pushing to GitHub..."
echo ""
echo "You may be asked to authenticate with GitHub."
echo "Use your GitHub username and Personal Access Token (not password)."
echo ""
echo "To create a token:"
echo "1. Go to GitHub.com → Settings → Developer settings → Personal access tokens"
echo "2. Generate new token (classic)"
echo "3. Select 'repo' scope"
echo "4. Use the token as password when prompted"
echo ""

git push -u origin main

if [ $? -eq 0 ]; then
    echo ""
    echo "========================================"
    echo "Successfully uploaded to GitHub! 🎉"
    echo "========================================"
    echo ""
    echo "Your repository: https://github.com/devloperds/pos-man-assess"
    echo ""
else
    echo ""
    echo "========================================"
    echo "Upload failed!"
    echo "========================================"
    echo ""
    echo "Common issues:"
    echo "1. Repository doesn't exist on GitHub"
    echo "   - Create it at: https://github.com/new"
    echo "   - Name: pos-man-assess"
    echo "   - Don't initialize with README"
    echo ""
    echo "2. Authentication failed"
    echo "   - Use Personal Access Token, not password"
    echo "   - Get token from: https://github.com/settings/tokens"
    echo ""
    echo "3. Repository already has content"
    echo "   - Use: git push -f origin main"
    echo "   - Warning: This will overwrite remote content"
    echo ""
fi
