use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
const DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Wolf", "Werewolf"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
const NIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::BecomeDayNight(DayNight::Night),
            Instruction::TransformChosenControlledSubtypes(&["Human", "Werewolf"]),
        ],
    ),
    ..CardRules::EMPTY
};
const OLD_WOLF: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn each_attacking_wolf_who_hits_a_player_creates_its_own_draw_trigger() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &DRAW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let wolves = [
        put(&mut g, p, "Snarling Wolf", Zone::Battlefield),
        put(&mut g, p, "Snarling Wolf", Zone::Battlefield),
    ];
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for id in [wolves[0], wolves[1], bear] {
        act(&mut g, Action::Attack { card: id });
    }
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    for wolf in wolves {
        assert!(g.state.stack.iter().any(|i| {
            i.damage_event
                .as_ref()
                .is_some_and(|hit| hit.dealer == Some(g.object_ref(wolf)))
        }));
    }
    let before = g.state.players[p.index()].cards_drawn_this_turn;
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 2);
}
#[test]
fn night_changes_bound_faces_before_selecting_an_untargeted_subset_of_other_human_werewolves() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &NIGHT),
        (Card::from_name("Weaver of Blossoms").unwrap(), &OLD_WOLF),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let old = [
        put(&mut g, p, "Weaver of Blossoms", Zone::Battlefield),
        put(&mut g, p, "Weaver of Blossoms", Zone::Battlefield),
    ];
    let enemy = put(&mut g, p.other(), "Weaver of Blossoms", Zone::Battlefield);
    let bound = put(&mut g, p, "Fearful Villager", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    assert_eq!(g.object_view(bound).name, "Fearsome Werewolf");
    let choose_object = |g: &Game, id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    for id in [enemy, bound] {
        let action = choose_object(&g, id);
        reject(&mut g, action);
    }
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert_eq!(none.object_view(old[0]).name, "Weaver of Blossoms");
    let choose = choose_object(&g, old[0]);
    act(&mut g, choose);
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert_eq!(g.object_view(old[0]).name, "Blossom-Clad Werewolf");
    assert_eq!(g.object_view(old[1]).name, "Weaver of Blossoms");
}
