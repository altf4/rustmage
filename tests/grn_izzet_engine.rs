//! Shared GRN Izzet stack and announcement rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const SPELL_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Spell));

const COUNTER_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(SPELL_TARGET, &[Instruction::CounterAndDamageController(2)]),
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        SPELL_TARGET,
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn counter_damage_uses_the_copy_controller_even_if_the_copy_cannot_be_countered() {
    let fork = Card::from_name("Impulse").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNTER_DAMAGE), (fork, &COPY_SPELL)]);
    for protected in [false, true] {
        let mut game = scenario(P);
        let original = put(&mut game, P, "Opt", Zone::Hand);
        let copier = spawn(&mut game, P.other(), fork, Zone::Hand);
        let counter = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, original, None);
        act(&mut game, Action::Pass);
        cast(&mut game, copier, Some(Target::Spell(original)));
        pass_pair(&mut game);
        let copy = game.state.stack.last().unwrap();
        assert!(copy.is_copy);
        assert_eq!(copy.controller, P.other());
        let id = copy.id;
        if protected {
            game.state
                .uncounterable_spell_ids
                .get_or_insert_with(Default::default)
                .push(id);
        }
        let before = game.state.players.each_ref().map(|player| player.life);
        cast(&mut game, counter, Some(Target::Stack(id)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.iter().any(|item| item.id == id), protected);
        assert_eq!(game.object_view(original).zone, Zone::Stack);
        assert_eq!(
            game.state.players.each_ref().map(|player| player.life),
            [before[0], before[1] - 2]
        );
    }
}
