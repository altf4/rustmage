pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5296), 1)]),
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ARTIFACT
                },
                own_turn: false,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::AddPoison(PlayerSet::Targeted, 2)],
        },
    ],
    ..CardRules::EMPTY
};
