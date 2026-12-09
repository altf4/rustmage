pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::RemoveKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::DEFENDER,
                },
                Instruction::GrantKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SetColors {
                    subject: Subject::Source,
                    colors: ColorValue::Fixed(2),
                    duration: AnimationDuration::Permanent,
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(5),
                    toughness: Some(4),
                },
            ],
            guard: ActivationGuard::SourceLacksKeyword(Keywords::DEFENDER),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                colored: [0, 2, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
            guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::SourceHasColor(
                ChoiceColor::Blue,
            )),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
