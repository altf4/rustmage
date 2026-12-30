const CREATURE_OR_WALKER: u16 = CREATURE_KIND | PLANESWALKER_KIND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: CREATURE_OR_WALKER,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::DestroyKindsExceptRemembered(CREATURE_OR_WALKER),
        ],
    ),
    ..CardRules::EMPTY
};
