const VIGILANCE: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
        CreatureFilter::YOURS.with_subtype("Phyrexian"),
        Keywords::VIGILANCE,
    ))],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(4),
        },
    ])],
    ..CardRules::EMPTY
};
