const BEAR: Card = Card::from_catalogue_id(5414);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::ControllingAnyKind(16 | 32),
                token: BEAR,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
                },
                BattlefieldGroupEffect::Destroy,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
