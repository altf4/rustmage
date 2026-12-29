// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/spiritcall_enthusiast_scrollboost"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
