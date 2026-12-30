// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::White, 1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Angel")),
        },
    )])],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OtherSubtypeEntryCounters("Angel")],
    }],
    ..CardRules::EMPTY
};
