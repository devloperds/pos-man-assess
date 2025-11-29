#!/bin/bash

# GoQuant Position System Test Script

set -e

echo "===================================="
echo "Running GoQuant Position System Tests"
echo "===================================="

# Test type (default: all)
TEST_TYPE=${1:-all}

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

run_test() {
    local test_name=$1
    local test_command=$2
    
    echo ""
    echo "Running: $test_name"
    echo "-----------------------------------"
    
    if eval "$test_command"; then
        echo -e "${GREEN}✓ $test_name passed${NC}"
        return 0
    else
        echo -e "${RED}✗ $test_name failed${NC}"
        return 1
    fi
}

FAILED_TESTS=0

case $TEST_TYPE in
    all)
        echo "Running all tests..."
        
        # Anchor program tests
        run_test "Anchor Program Tests" "anchor test" || ((FAILED_TESTS++))
        
        # Rust backend tests
        run_test "Margin Calculator Tests" "cd backend && cargo test margin_calculator_tests" || ((FAILED_TESTS++))
        run_test "Integration Tests" "cd backend && cargo test integration_tests" || ((FAILED_TESTS++))
        run_test "All Backend Tests" "cd backend && cargo test" || ((FAILED_TESTS++))
        
        ;;
        
    program)
        echo "Running Anchor program tests..."
        run_test "Anchor Program Tests" "anchor test" || ((FAILED_TESTS++))
        ;;
        
    backend)
        echo "Running backend tests..."
        run_test "All Backend Tests" "cd backend && cargo test" || ((FAILED_TESTS++))
        ;;
        
    unit)
        echo "Running unit tests..."
        run_test "Margin Calculator Tests" "cd backend && cargo test margin_calculator_tests" || ((FAILED_TESTS++))
        ;;
        
    integration)
        echo "Running integration tests..."
        run_test "Integration Tests" "cd backend && cargo test integration_tests" || ((FAILED_TESTS++))
        ;;
        
    *)
        echo "Error: Invalid test type. Use: all, program, backend, unit, or integration"
        exit 1
        ;;
esac

echo ""
echo "===================================="
if [ $FAILED_TESTS -eq 0 ]; then
    echo -e "${GREEN}All tests passed!${NC}"
    exit 0
else
    echo -e "${RED}$FAILED_TESTS test(s) failed${NC}"
    exit 1
fi
