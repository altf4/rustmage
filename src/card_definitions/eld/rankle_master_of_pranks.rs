const DISCARD: Instruction = Instruction::discard_from(PlayerSet::Each, AmountValue::Fixed(1));
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1));
const DRAW: Instruction = Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1));
const SACRIFICE: Instruction =
    Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::optional_modes(&[
            SpellMode::no_modes("Choose no modes."),
            SpellMode::untargeted("Each player discards a card.", &[DISCARD]),
            SpellMode::untargeted("Each player loses 1 life and draws a card.", &[LOSE, DRAW]),
            SpellMode::untargeted(
                "Each player discards a card, loses 1 life and draws a card.",
                &[DISCARD, LOSE, DRAW],
            ),
            SpellMode::untargeted("Each player sacrifices a creature.", &[SACRIFICE]),
            SpellMode::untargeted(
                "Each player discards a card and sacrifices a creature.",
                &[DISCARD, SACRIFICE],
            ),
            SpellMode::untargeted(
                "Each player loses 1 life, draws a card and sacrifices a creature.",
                &[LOSE, DRAW, SACRIFICE],
            ),
            SpellMode::untargeted(
                "Each player discards a card, loses 1 life, draws a card and sacrifices a creature.",
                &[DISCARD, LOSE, DRAW, SACRIFICE],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
