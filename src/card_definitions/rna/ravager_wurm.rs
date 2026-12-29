const NONMANA_LAND: TargetRule = TargetRule::Filtered {
    base: &TargetRule::LAND,
    predicate: &TargetPredicate::HasNonmanaActivatedAbility,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility::enters(&[Instruction::optional_modes(&[
        SpellMode::no_modes("Choose no mode"),
        SpellMode {
            text: "Fight another player's creature",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::FightSource],
        },
        SpellMode {
            text: "Destroy a land with a nonmana activation",
            targets: one(NONMANA_LAND),
            program: &[Instruction::DESTROY],
        },
    ])])],
    ..CardRules::EMPTY
};
