const REMOVE: Instruction = Instruction::RemovePlayerCreatureAbilities {
    players: PlayerSet::Each,
    duration: AnimationDuration::EndOfTurn,
};
const CHOOSE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::CREATURE,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};
const PROTECT: Instruction = Instruction::GrantRememberedCreatures(Keywords::INDESTRUCTIBLE);
const DESTROY: Instruction =
    Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy);
const fn destroy_cost(generic: u32) -> ManaCost {
    ManaCost {
        colored: [2, 0, 0, 0, 0, 0],
        generic,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Remove creature abilities", &[REMOVE]),
        SpellMode::untargeted("Grant indestructible", &[CHOOSE, PROTECT]),
        SpellMode::untargeted("Destroy all creatures", &[DESTROY]),
        SpellMode::untargeted(
            "Remove abilities + Grant indestructible",
            &[REMOVE, CHOOSE, PROTECT],
        ),
        SpellMode::untargeted("Remove abilities + Destroy creatures", &[REMOVE, DESTROY]),
        SpellMode::untargeted(
            "Grant indestructible + Destroy creatures",
            &[CHOOSE, PROTECT, DESTROY],
        ),
        SpellMode::untargeted(
            "Remove abilities + Grant indestructible + Destroy creatures",
            &[REMOVE, CHOOSE, PROTECT, DESTROY],
        ),
    ]),
    mode_costs: Some(&[
        generic(1),
        generic(1),
        destroy_cost(3),
        generic(2),
        destroy_cost(4),
        destroy_cost(4),
        destroy_cost(5),
    ]),
    mode_counts: Some(&[1, 1, 1, 2, 2, 2, 3]),
    ..CardRules::EMPTY
};
