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
                0, 0, 1, 0, 0, 0,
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
                colored: [0, 0, 1, 0, 0, 0],
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::AnimateSourceColored(
                    AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Beholder"]),
                        base: Some((3, 3)),
                        keywords: Keywords::MENACE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    4,
                ),
                Instruction::GrantSourceTriggerUntilEndOfTurn(0),
            ],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacksDefendingPlayer),
        targets: one(TargetRule::graveyard(0, TargetRelation::DefendingPlayer)),
        program: &[Instruction::ExileGraveTargets],
    }],
    ..CardRules::EMPTY
};
