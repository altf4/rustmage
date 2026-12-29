pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesUntapped,
            &[
                Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
                Instruction::draw(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayFromOutsideOwnHand(&TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            &[Instruction::draw(1)],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
