pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 0, 0,
            ]))],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 4,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AnimateSourceColored(
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Dragon"]),
                    base: Some((3, 4)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
                1,
            )],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
