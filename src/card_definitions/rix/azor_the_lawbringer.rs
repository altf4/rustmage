// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ProhibitSpellKindsOnNextOwnTurn {
            players: PlayerSet::Opponent,
            kinds: INSTANT_OR_SORCERY,
        }]),
        TriggeredAbility::attacks(&[
            Instruction::MayPayManaPlusX {
                cost: ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
                ),
                skip: 2,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
            Instruction::Draw(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
        ]),
    ],
    ..CardRules::EMPTY
};
