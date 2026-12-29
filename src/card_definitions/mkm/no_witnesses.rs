// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::MostCreatures,
                token: Card::from_catalogue_id(5296),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Destroy,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
