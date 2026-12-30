// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5493),
        1,
    )])],
    activated: &[ActivatedAbility::equip(generic(2))],

    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedAllCreatureTypes,
            StaticAbilityFragment::attachment_stats(1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
