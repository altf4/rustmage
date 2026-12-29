pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Antimagic Cone",
                targets: TargetPlan::NONE,
                program: &[Instruction::sacrifice(
                    PlayerSet::Opponent,
                    SacrificeFilter {
                        kinds: ENCHANTMENT_KIND,
                        ..SacrificeFilter::ANY
                    },
                    1,
                )],
            },
            SpellMode {
                text: "Fear Ray",
                targets: TargetPlan::NONE,
                program: &[Instruction::grant_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    Keywords::MENACE,
                )],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
