pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseOutsideNoncreatureCard],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10401)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
