pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Each,
                kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
            },
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(692)),
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 0, 0, 1, 0],
                generic: 4,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 0, 0],
                generic: 4,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
