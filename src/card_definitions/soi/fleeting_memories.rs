pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::investigate(Card::from_catalogue_id(5296), 1)]),
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::mill(PlayerSet::Targeted, 3)],
        },
    ],
    ..CardRules::EMPTY
};
