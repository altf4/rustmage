pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10419)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
