pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        &[
            Instruction::EXILE,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandPermanent {
                    maximum: u64::MAX,
                    tapped: false,
                },
                players: PlayerSet::TargetController,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
