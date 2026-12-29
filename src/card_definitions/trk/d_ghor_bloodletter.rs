// Pinned Oracle and complete XMage class: modal entry affects all other creatures or sacrifices.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "All other creatures get -1/-1 until end of turn.",
                targets: TargetPlan::NONE,
                program: &[Instruction::grow_group(
                    BattlefieldGroup::Creatures(&[CreatureFilter {
                        other: true,
                        ..CreatureFilter::ANY
                    }]),
                    -1,
                    -1,
                )],
            },
            SpellMode {
                text: "Each player sacrifices a creature of their choice.",
                targets: TargetPlan::NONE,
                program: &[Instruction::sacrifice(
                    PlayerSet::Each,
                    SacrificeFilter::CREATURE,
                    1,
                )],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
