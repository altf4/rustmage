// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(3),
            toughness: Some(3),
        }],
    }],
    activated: &[
        ActivatedAbility::tap_for_colors::<18>(),
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 1, 0],
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AnimateSourceColored(
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Plant"]),
                    base: Some((5, 5)),
                    keywords: Keywords::TRAMPLE,
                    duration: AnimationDuration::EndOfTurn,
                },
                18,
            )],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
