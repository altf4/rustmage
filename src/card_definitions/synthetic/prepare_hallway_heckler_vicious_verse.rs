// Vicious Verse prepared by Hallway Heckler.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::OPPONENT), &[Instruction::damage(1)]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        prepared_identity: Some("@prepare/hallway_heckler_vicious_verse"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
