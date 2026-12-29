pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[
            Instruction::draw(1),
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
