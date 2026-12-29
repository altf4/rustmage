const NONMANA_LAND: TargetRule = TargetRule::Filtered {
    base: &TargetRule::LAND,
    predicate: &TargetPredicate::HasNonmanaActivatedAbility,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::optional_modes(&[
            SpellMode {
                text: "Choose no mode",
                targets: TargetPlan::NONE,
                program: &[],
            },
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
        ])],
    }],
    ..CardRules::EMPTY
};
