const DENY_LIFE: Instruction = Instruction::ProhibitLifeGainThisTurn(PlayerSet::Opponent);
const DAMAGE: Instruction = Instruction::damage_players(PlayerSet::Opponent, 3);
const PUT_LAND: Instruction = Instruction::MayPutHandLand {
    tapped: false,
    skip: 0,
};
const BOOST: Instruction = Instruction::AffectBattlefieldGroup {
    group: BattlefieldGroup::YOUR_CREATURES,
    predicates: &[],
    effect: BattlefieldGroupEffect::Modify {
        power: 1,
        toughness: 1,
        amount: AmountValue::Fixed(1),
        keywords: Keywords::REACH,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Prevent opposing life gain and deal damage",
            &[DENY_LIFE, DAMAGE],
        ),
        SpellMode::untargeted(
            "Prevent opposing life gain and put a land onto the battlefield",
            &[DENY_LIFE, PUT_LAND],
        ),
        SpellMode::untargeted(
            "Prevent opposing life gain and strengthen your creatures",
            &[DENY_LIFE, BOOST],
        ),
        SpellMode::untargeted(
            "Deal damage and put a land onto the battlefield",
            &[DAMAGE, PUT_LAND],
        ),
        SpellMode::untargeted(
            "Deal damage and strengthen your creatures",
            &[DAMAGE, BOOST],
        ),
        SpellMode::untargeted(
            "Put a land onto the battlefield and strengthen your creatures",
            &[PUT_LAND, BOOST],
        ),
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
