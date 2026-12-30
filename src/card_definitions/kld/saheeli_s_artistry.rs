const COPY_ARTIFACT: Instruction = Instruction::copy_tokens(Subject::Targets, 1);
const COPY_CREATURE: Instruction = Instruction::CreateCopyToken {
    players: PlayerSet::Controller,
    subject: Subject::Targets,
    amount: AmountValue::Fixed(1),
    tapped: false,
    exceptions: CopyExceptions::ARTIFACT,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Copy target artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[COPY_ARTIFACT],
        },
        SpellMode {
            text: "Copy target creature as an artifact",
            targets: one(TargetRule::CREATURE),
            program: &[COPY_CREATURE],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[COPY_ARTIFACT, Instruction::SelectGroup(1), COPY_CREATURE],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
