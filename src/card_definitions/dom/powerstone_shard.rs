const SHARDS: StatValue = StatValue::NamedCount {
    filter: CountFilter::controlled(ARTIFACT_KIND),
    name: "Powerstone Shard",
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: ManaProduction::COLORLESS_MASK,
            amount: &SHARDS,
        },
    )])],
    ..CardRules::EMPTY
};
