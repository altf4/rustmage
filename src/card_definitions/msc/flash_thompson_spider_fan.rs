const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Heckle",
                targets: TargetPlan::Single(CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Hero Worship",
                targets: TargetPlan::Single(CREATURE),
                program: &[Instruction::Untap(Subject::Targets)],
            },
            SpellMode {
                text: "Choose both",
                targets: TargetPlan::Groups(&[CREATURE, CREATURE]),
                program: &[
                    Instruction::Tap(Subject::Targets),
                    Instruction::SelectGroup(1),
                    Instruction::Untap(Subject::Targets),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
