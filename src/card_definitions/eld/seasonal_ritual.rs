pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10539)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
