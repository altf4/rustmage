// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[
            Instruction::EXILE,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(5296),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
