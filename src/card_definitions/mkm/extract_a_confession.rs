pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfEvidence { skip: 2 },
            Instruction::SacrificeGreatestPower,
            Instruction::Skip(1),
            Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::CREATURE, 1),
        ],
    ),
    extras: &CardExtras {
        collect_evidence: Some((6, 0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
