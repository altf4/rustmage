pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "3/1 Human Warrior with trample and haste",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(
                        Card::from_catalogue_id(10647),
                        1,
                    )],
                },
                SpellMode {
                    text: "2/1 Human Cleric with lifelink and haste",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(
                        Card::from_catalogue_id(10645),
                        1,
                    )],
                },
                SpellMode {
                    text: "1/2 Human Rogue with haste that deals 1 damage to any target when it enters",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(
                        Card::from_catalogue_id(10646),
                        1,
                    )],
                },
            ],
            selection: ModeSelection::Random,
        }],
    }],
    ..CardRules::EMPTY
};
