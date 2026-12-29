// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        prepared_spell: Some(Card(5377)),
        enters_prepared: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 1),
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card(5302), 1)])
    }],
    ..CardRules::EMPTY
};
