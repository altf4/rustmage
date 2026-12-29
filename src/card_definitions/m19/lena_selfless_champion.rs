pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card::from_catalogue_id(5318),
        amount: AmountValue::Stat(StatValue::Count(CountFilter {
            cards_only: true,
            ..CountFilter::controlled(CREATURE_KIND)
        })),
        tapped: false,
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::PowerLessThanSourcePower],
            effect: BattlefieldGroupEffect::Grant(Keywords::INDESTRUCTIBLE),
        }],
    )],
    ..CardRules::EMPTY
};
