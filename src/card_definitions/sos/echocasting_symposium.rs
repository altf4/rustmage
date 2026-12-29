// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::CreateCopyTokenForPlayer {
                subject: Subject::Targets,
                amount: 1,
                player: PlayerSet::Targeted,
            },
            Instruction::Paradigm { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::CastParadigmCopy],
    )],
    ..CardRules::EMPTY
};
