pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::AsThoughFlashWithGraveyardKinds {
            kinds: INSTANT_OR_SORCERY,
            minimum: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
