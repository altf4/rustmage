// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(5),
        Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(5),
        },
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Phyrexian"),
            Keywords::REACH,
        ))],
    }],
    ..CardRules::EMPTY
};
