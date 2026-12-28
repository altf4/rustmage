const SPELL: TargetSpec = TargetSpec::one(TargetRule::Spell);
const ABILITY: TargetSpec = TargetSpec::one(TargetRule::Ability);
const PERMANENT: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::creature_you_control());
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const COUNTER: Instruction = Instruction::Counter;
const BOUNCE: Instruction = Instruction::ReturnToHand;
const COPY: Instruction = Instruction::CreateCopyTokenFromTargetWithLki;
const DRAW: Instruction = Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1));

// Each selected mode keeps its own targets and runs in the listed rules order.
macro_rules! mode {
    ($label:literal; $target:ident => $program:ident $(, $group:literal: $next:ident => $action:ident)*) => {
        SpellMode {
            text: $label,
            targets: TargetPlan::Groups(&[$target, $($next),*]),
            program: &[$program, $(Instruction::SelectGroup($group), $action),*],
        }
    };
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        mode!("Counter spell"; SPELL => COUNTER),
        mode!("Counter ability"; ABILITY => COUNTER),
        mode!("Return permanent"; PERMANENT => BOUNCE),
        mode!("Copy creature"; CREATURE => COPY),
        mode!("Draw"; PLAYER => DRAW),
        mode!("Counter spell and ability"; SPELL => COUNTER, 1: ABILITY => COUNTER),
        mode!("Counter spell, return permanent"; SPELL => COUNTER, 1: PERMANENT => BOUNCE),
        mode!("Counter spell, copy creature"; SPELL => COUNTER, 1: CREATURE => COPY),
        mode!("Counter spell, draw"; SPELL => COUNTER, 1: PLAYER => DRAW),
        mode!("Counter ability, return permanent"; ABILITY => COUNTER, 1: PERMANENT => BOUNCE),
        mode!("Counter ability, copy creature"; ABILITY => COUNTER, 1: CREATURE => COPY),
        mode!("Counter ability, draw"; ABILITY => COUNTER, 1: PLAYER => DRAW),
        mode!("Return permanent, copy creature"; PERMANENT => BOUNCE, 1: CREATURE => COPY),
        mode!("Return permanent, draw"; PERMANENT => BOUNCE, 1: PLAYER => DRAW),
        mode!("Copy creature, draw"; CREATURE => COPY, 1: PLAYER => DRAW),
        mode!("Counter both, return permanent"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: PERMANENT => BOUNCE),
        mode!("Counter both, copy creature"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: CREATURE => COPY),
        mode!("Counter both, draw"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: PLAYER => DRAW),
        mode!("Counter spell, return permanent, copy creature"; SPELL => COUNTER, 1: PERMANENT => BOUNCE, 2: CREATURE => COPY),
        mode!("Counter spell, return permanent, draw"; SPELL => COUNTER, 1: PERMANENT => BOUNCE, 2: PLAYER => DRAW),
        mode!("Counter spell, copy creature, draw"; SPELL => COUNTER, 1: CREATURE => COPY, 2: PLAYER => DRAW),
        mode!("Counter ability, return permanent, copy creature"; ABILITY => COUNTER, 1: PERMANENT => BOUNCE, 2: CREATURE => COPY),
        mode!("Counter ability, return permanent, draw"; ABILITY => COUNTER, 1: PERMANENT => BOUNCE, 2: PLAYER => DRAW),
        mode!("Counter ability, copy creature, draw"; ABILITY => COUNTER, 1: CREATURE => COPY, 2: PLAYER => DRAW),
        mode!("Return permanent, copy creature, draw"; PERMANENT => BOUNCE, 1: CREATURE => COPY, 2: PLAYER => DRAW),
        mode!("Counter both, return permanent, copy creature"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: PERMANENT => BOUNCE, 3: CREATURE => COPY),
        mode!("Counter both, return permanent, draw"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: PERMANENT => BOUNCE, 3: PLAYER => DRAW),
        mode!("Counter both, copy creature, draw"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: CREATURE => COPY, 3: PLAYER => DRAW),
        mode!("Counter spell, return permanent, copy creature, draw"; SPELL => COUNTER, 1: PERMANENT => BOUNCE, 2: CREATURE => COPY, 3: PLAYER => DRAW),
        mode!("Counter ability, return permanent, copy creature, draw"; ABILITY => COUNTER, 1: PERMANENT => BOUNCE, 2: CREATURE => COPY, 3: PLAYER => DRAW),
        mode!("Choose all five modes"; SPELL => COUNTER, 1: ABILITY => COUNTER, 2: PERMANENT => BOUNCE, 3: CREATURE => COPY, 4: PLAYER => DRAW),
    ]),
    mode_counts: Some(&[
        1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 5,
    ]),
    ..CardRules::EMPTY
};
