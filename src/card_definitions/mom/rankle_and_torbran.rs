const TREASURE: Instruction = Instruction::CreateTokens {
    players: PlayerSet::Each,
    token: Card::from_catalogue_id(5302),
    amount: AmountValue::Fixed(1),
    tapped: false,
};
const SACRIFICE: Instruction =
    Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1);
const DAMAGE: Instruction = Instruction::IncreaseDamageToPlayersOrBattlesThisTurn(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceCombatDamagePlayerOrBattle,
        &[Instruction::optional_modes(&[
            SpellMode::no_modes("No modes"),
            SpellMode::untargeted("Treasure", &[TREASURE]),
            SpellMode::untargeted("Sacrifice", &[SACRIFICE]),
            SpellMode::untargeted("Increase damage", &[DAMAGE]),
            SpellMode::untargeted("Treasure and sacrifice", &[TREASURE, SACRIFICE]),
            SpellMode::untargeted("Treasure and damage", &[TREASURE, DAMAGE]),
            SpellMode::untargeted("Sacrifice and damage", &[SACRIFICE, DAMAGE]),
            SpellMode::untargeted("All three modes", &[TREASURE, SACRIFICE, DAMAGE]),
        ])],
    )],
    ..CardRules::EMPTY
};
