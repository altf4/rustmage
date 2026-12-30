pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5260),
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                tapped: false,
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::INDESTRUCTIBLE),
        ],
    ),
    ..CardRules::EMPTY
};
