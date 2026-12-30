// Peer Review prepared by Fatehold Chronologist.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5298), 1),
            Instruction::surveil(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Blue])],
        prepared_identity: Some("@prepare/fatehold_chronologist_peer_review"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
