pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                2,
            ),
            Instruction::draw(1),
            Instruction::create_tokens(Card(5302), 1),
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
