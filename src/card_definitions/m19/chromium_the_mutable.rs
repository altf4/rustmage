pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveAbilities {
                subject: Subject::Source,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::ChangeSourceCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Human"]),
                base: Some((1, 1)),
                keywords: Keywords::HEXPROOF,
                duration: AnimationDuration::EndOfTurn,
            }),
            Instruction::CannotBeBlockedThisTurn(Subject::Source),
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
