// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnBattlefield {
                filters: &[BattlefieldFilter::CREATURE],
                attacking: false,
                players: None,
            },
            Instruction::OptionalWheel {
                amount: 7,
                shuffle: true,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
