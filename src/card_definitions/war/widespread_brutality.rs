// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(11159),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                subtype: &["Zombie"],
                remember: true,
            },
            Instruction::DamageNonArmiesFromAmassedArmy,
        ],
    ),
    ..CardRules::EMPTY
};
