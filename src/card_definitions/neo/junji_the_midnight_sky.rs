pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::MENACE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Each opponent discards and loses life",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(2)),
                    Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                ],
            },
            SpellMode {
                text: "Return a non-Dragon creature card and lose life",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any),
                    predicate: &TargetPredicate::WithoutSubtype("Dragon"),
                }),
                program: &[
                    Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
                    Instruction::lose_life(2),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
