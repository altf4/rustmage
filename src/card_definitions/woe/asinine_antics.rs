pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateRolesMatching {
            token: Card(5263),
            filter: CreatureFilter::OPPONENTS,
        }],
    ),
    extras: &CardExtras {
        flash_surcharge: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
