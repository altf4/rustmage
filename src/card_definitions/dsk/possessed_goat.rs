// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::Always),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana(generic(3))
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 3),
                Instruction::AddCharacteristics {
                    subject: Subject::Source,
                    addition: CharacteristicAddition {
                        card_types: 0,
                        creature_types: &["Demon"],
                        colors: colors::BLACK,
                        duration: AnimationDuration::Permanent,
                    },
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
