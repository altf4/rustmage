// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(3)]),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
