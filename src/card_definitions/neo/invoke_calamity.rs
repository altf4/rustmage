pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CastHandOrGraveyardFree {
                spell_kinds: INSTANT_OR_SORCERY,
                maximum_casts: 2,
                total_mana_value: 6,
                exile_on_graveyard: true,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
