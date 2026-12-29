// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::CreateCopyToken {
                players: PlayerSet::Targeted,
                subject: Subject::Targets,
                amount: AmountValue::Fixed(1),
                tapped: false,
                exceptions: CopyExceptions::NONE,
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
