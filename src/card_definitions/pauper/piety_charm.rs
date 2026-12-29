pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Aura attached to a creature.",
            targets: one(TargetRule::Filtered {
                base: &object(32),
                predicate: &TargetPredicate::AuraAttachedToCreature,
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Target Soldier creature gets +2/+2 until end of turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Soldier"),
            }),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        SpellMode {
            text: "Creatures you control gain vigilance until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::VIGILANCE,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
