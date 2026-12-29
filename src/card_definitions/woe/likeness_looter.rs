// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::discard(1)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::ActivationX,
                Instruction::CopySourceFromGraveyardRetainingActivation {
                    blueprint_group: 0,
                    keywords: Keywords::FLYING,
                },
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
