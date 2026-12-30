// Direct typed Oracle behavior; source and dependencies pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::one(TargetRule::your_permanent(0)),
        ]),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Targeted,
        }],
    ),
    ..CardRules::EMPTY
};
