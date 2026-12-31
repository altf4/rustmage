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
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::CREATURE),
            &[
                Instruction::Damage {
                    amount: AmountValue::Fixed(1),
                    mode: DamageMode::Record(DamageRecord::ColorlessCreatures),
                },
                Instruction::TapDamagedPermanents,
            ],
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    ..CardRules::EMPTY
};
