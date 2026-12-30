// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::BLUE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
