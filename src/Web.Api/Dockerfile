FROM mcr.microsoft.com/dotnet/aspnet:10.0 AS base
WORKDIR /app
EXPOSE 5000
RUN apt-get update && apt-get install -y --no-install-recommends curl fontconfig fonts-farsiweb libfreetype6 libx11-6 libxext6 libxrender1 libxcb1 libxcb-render0 libxcb-shape0 libxcb-xfixes0 libxcb-shm0 libxcb-util1 libgdiplus \
    && ARCH="$(uname -m)" \
    && if [ "$ARCH" = "aarch64" ]; then MULTIARCH="aarch64-linux-gnu"; RID="linux-arm64"; else MULTIARCH="x86_64-linux-gnu"; RID="linux-x64"; fi \
    && GDIPLUS_SO="/usr/lib/libgdiplus.so" \
    && if [ ! -e "$GDIPLUS_SO" ]; then GDIPLUS_SO="/usr/lib/${MULTIARCH}/libgdiplus.so"; fi \
    && if [ ! -e "$GDIPLUS_SO" ]; then GDIPLUS_SO="$(find /usr/lib -maxdepth 2 -name 'libgdiplus.so*' | head -n 1)"; fi \
    && ln -sf "$GDIPLUS_SO" /usr/lib/libgdiplus \
    && mkdir -p "/usr/lib/${MULTIARCH}" \
    && ln -sf "$GDIPLUS_SO" "/usr/lib/${MULTIARCH}/libgdiplus.dll.so" \
    && ln -sf "$GDIPLUS_SO" "/usr/lib/${MULTIARCH}/gdiplus.dll.so" \
    && ln -sf "$GDIPLUS_SO" /app/libgdiplus.dll.so \
    && ln -sf "$GDIPLUS_SO" /app/gdiplus.dll.so \
    && mkdir -p "/app/runtimes/${RID}/native" \
    && ln -sf "$GDIPLUS_SO" "/app/runtimes/${RID}/native/libgdiplus.dll.so" \
    && ln -sf "$GDIPLUS_SO" "/app/runtimes/${RID}/native/gdiplus.dll.so" \
    && ldconfig \
    && rm -rf /var/lib/apt/lists/*


COPY src/Infrastructure/Reports/Html/Resources/fonts/*.ttf /usr/share/fonts/truetype/
COPY docker/deploy/fonts/ /opt/vohumanah-fonts/
COPY docker/deploy/entrypoint-fonts.sh /opt/entrypoint-fonts.sh
RUN fc-cache -fv && sed -i 's/\r$//' /opt/entrypoint-fonts.sh && chmod +x /opt/entrypoint-fonts.sh

FROM mcr.microsoft.com/dotnet/sdk:10.0 AS build
ARG BUILD_CONFIGURATION=Release
WORKDIR /src
COPY ["Directory.Packages.props", "."]
COPY ["Directory.Build.props", "."]
COPY ["src/Web.Api/Web.Api.csproj", "src/Web.Api/"]
COPY ["src/Infrastructure/Infrastructure.csproj", "src/Infrastructure/"]
COPY ["src/Application/Application.csproj", "src/Application/"]
COPY ["src/Domain/Domain.csproj", "src/Domain/"]
COPY ["src/SharedKernel/SharedKernel.csproj", "src/SharedKernel/"]
COPY ["src/Analyzers/Analyze.Architecture/Analyze.Architecture.csproj", "src/Analyzers/Analyze.Architecture/"]
COPY ["src/External/ReportViewer/ReportViewer.csproj", "src/External/ReportViewer/"]
RUN dotnet restore "./src/Web.Api/Web.Api.csproj"
COPY . .
WORKDIR "/src/src/Web.Api"
RUN dotnet build "./Web.Api.csproj" -c $BUILD_CONFIGURATION -o /app/build

FROM build AS publish
ARG BUILD_CONFIGURATION=Release
RUN dotnet publish "./Web.Api.csproj" -c $BUILD_CONFIGURATION -o /app/publish /p:UseAppHost=false

FROM base AS final
WORKDIR /app
COPY --from=publish /app/publish .
ENTRYPOINT ["/opt/entrypoint-fonts.sh"]
