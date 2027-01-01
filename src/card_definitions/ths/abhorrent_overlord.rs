pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(19857),
            amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Black)),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
