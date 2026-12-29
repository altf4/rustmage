const LEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(true);
const NONLEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(false);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted("Destroy legendary creatures", &[LEGENDARY]),
        SpellMode::untargeted("Destroy nonlegendary creatures", &[NONLEGENDARY]),
        SpellMode::untargeted("Destroy both groups", &[LEGENDARY, NONLEGENDARY]),
    ])])],
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
