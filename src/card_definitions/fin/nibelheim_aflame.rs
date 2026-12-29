// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::OtherCreatures,
                factor: 1,
            },
            Instruction::IfCastFromGraveyard { skip: 2 },
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::draw(4),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
