FROM python:3.12-slim
WORKDIR /app

COPY requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt

COPY src ./src
RUN useradd --system --no-create-home --uid 10002 pragya_ml
USER pragya_ml

CMD ["python", "-m", "src.worker", "--check"]
