pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::GainControl {
            subject: Subject::Source,
            controller: PlayerSet::Opponent,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card::from_catalogue_id(5318),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
