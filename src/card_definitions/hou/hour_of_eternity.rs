pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ExileGraveyardTargetsCopyAsZombies {
                require_exile: true,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
