pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::optional_modes(&[
        SpellMode::no_modes("Choose no mode"),
        SpellMode {
            text: "Destroy target artifact an opponent controls",
            targets: one(TargetRule::opposing_permanent(ARTIFACT_KIND)),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Fight target Zombie an opponent controls",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(0),
                predicate: &TargetPredicate::Subtype("Zombie"),
            }),
            program: &[Instruction::FightSource],
        },
    ])])],
    ..CardRules::EMPTY
};
