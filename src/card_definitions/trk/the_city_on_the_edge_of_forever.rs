// Full Oracle and pinned XMage class reviewed. Chapter I creates the phasing-lock Human after phasing.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::PhaseOutAll(1 | 16),
                Instruction::create_tokens(Card(6017), 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::draw(2),
                Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        tokens: Some(true),
                        ..SacrificeFilter::CREATURE
                    },
                    1,
                ),
                Instruction::gain_life(5),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
