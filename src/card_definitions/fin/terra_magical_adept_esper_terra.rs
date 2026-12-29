// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 5),
        Instruction::may_recover_milled(MilledFilter::Kinds(ENCHANTMENT_KIND)),
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    4,
                    &[ChoiceColor::Red, ChoiceColor::Green],
                ))
            },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
