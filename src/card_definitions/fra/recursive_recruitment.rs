// Direct Oracle behavior; graveyard groups are counted after token creation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensWithGraveyardGroups {
            token: Card(5298),
            amount: 2,
            group: printed_nonzero!(3),
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            6,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
