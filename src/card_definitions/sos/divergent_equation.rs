// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
        ),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::RETURN_TO_HAND,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
