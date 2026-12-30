// Adventure spell of Gumdrop Poisoner, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5246), 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1908)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
