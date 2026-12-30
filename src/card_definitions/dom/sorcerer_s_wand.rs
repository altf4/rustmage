pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[
                Instruction::RememberCount(AmountValue::Fixed(1)),
                Instruction::IfSourceSubtype {
                    subtype: "Wizard",
                    skip: 1,
                },
                Instruction::RememberCount(AmountValue::Fixed(2)),
                Instruction::damage_amount(AmountValue::MovedCount),
            ],
        ),
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
