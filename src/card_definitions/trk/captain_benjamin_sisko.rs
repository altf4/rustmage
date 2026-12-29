// Oracle and official release notes reviewed; no pinned XMage class exists.
const OFFICERS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Officer"),
    ..CountFilter::controlled(0)
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(6008),
            amount: AmountValue::Stat(StatValue::DilemmasFacedThisTurn),
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &ChoiceColor::ALL))
        },
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(5),
                result: LibraryExile::Remember,
            },
            Instruction::CastRememberedExileFreeUpTo(OFFICERS),
        ],
    )],
    ..CardRules::EMPTY
};
