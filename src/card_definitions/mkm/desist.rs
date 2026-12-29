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
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
