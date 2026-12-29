// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: true,
            },
            &[Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::DiscardEventAmount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCycled,
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
