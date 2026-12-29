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
            targets: one(TargetRule::SPELL),
            program: &[COPY_SPELL],
        },
        SpellMode {
            text: "Copy a creature",
            targets: one(TargetRule::CREATURE),
            program: &[COPY_CREATURE],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::SPELL),
                TargetSpec::one(TargetRule::CREATURE),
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
                value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
                minimum: 8,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
