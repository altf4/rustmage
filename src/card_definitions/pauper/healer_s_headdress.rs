pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2])),
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                // The WW attachment is a separate instant-speed activation. Only the generic-cost ability is equip.
                Instruction::SelectGroup(0),
                Instruction::AttachSource,
            ],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(0, 2)],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 2,
                tap_attachment: false,
            }],
        },
    ],

    ..CardRules::EMPTY
};
