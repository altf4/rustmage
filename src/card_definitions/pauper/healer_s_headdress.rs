pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2])),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::AttachSource],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(0, 2),
            StaticAbilityFragment::AttachmentActivation {
                ability: 2,
                tap_attachment: false,
            },
        ],
    }],

    ..CardRules::EMPTY
};
