// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::LAND),
        &[Instruction::PreventNextControllerUntap(Subject::Targets)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17696)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
