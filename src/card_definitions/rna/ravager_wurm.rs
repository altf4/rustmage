const NONMANA_LAND: TargetRule = TargetRule::Filtered {
    base: &object(2),
    predicate: &TargetPredicate::HasNonmanaActivatedAbility,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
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
                    program: &[Instruction::Destroy],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
