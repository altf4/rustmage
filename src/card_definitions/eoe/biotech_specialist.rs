pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5238), 1)]),
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ARTIFACT,
                own_turn: false,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
