pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(3),
            Instruction::gain_life(6),
            Instruction::create_tokens(Card(5344), 3),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::discard(1),
                Instruction::lose_life(2),
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[
                Instruction::discard(3),
                Instruction::lose_life(6),
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 3),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
