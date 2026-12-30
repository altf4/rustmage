pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(6678),
    }])],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OtherEquipActivationReduction(1)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::DOUBLE_STRIKE,
            )],
        },
    ],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        3,
        &[ChoiceColor::White, ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
