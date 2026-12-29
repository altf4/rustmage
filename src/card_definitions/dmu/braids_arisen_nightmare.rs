pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter {
                    kinds: PERMANENT_KINDS & !BATTLE_KIND,
                    ..SacrificeFilter::ANY
                },
                SacrificeValue::CardTypes,
                3,
            ),
            Instruction::OpponentMaySacrificeMatchingCardType { skip_if_paid: 2 },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
