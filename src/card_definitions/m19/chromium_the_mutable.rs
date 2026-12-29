pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[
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
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
