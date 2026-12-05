interface Props {
    className?: string;
}

export default function BrandLockup({ className }: Props) {
    return <img className={className} src="/juno-lockup.svg" alt="Juno — Business, your way" />;
}
