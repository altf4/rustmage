const COPY_SPELL: Instruction = Instruction::CopyTargetSpell {
    group: 0,
    retarget: true,
    exceptions: CopyExceptions::NONE,
};
const COPY_CREATURE: Instruction = Instruction::CreateCopyToken {
    subject: Subject::Targets,
    amount: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Copy a spell",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
            program: &[COPY_SPELL],
        },
        SpellMode {
            text: "Copy a creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[COPY_CREATURE],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Spell),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[COPY_SPELL, Instruction::SelectGroup(1), COPY_CREATURE],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        spell_cannot_be_copied: true,
        cast_mode_requirements: &[(
            2,
            StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 1,
                    kind: 0,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                }),
                minimum: 8,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
