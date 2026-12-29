// Vicious Verse prepared by Whiplash Wordsmith.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::OPPONENT), &[Instruction::damage(1)]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        prepared_identity: Some("@prepare/whiplash_wordsmith_vicious_verse"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
