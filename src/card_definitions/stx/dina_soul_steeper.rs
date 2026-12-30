pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::SacrificeCostPower,
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
