pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Owners,
                cards_group: 0,
            },
            Instruction::gain_life(2),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
