use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FRONT: &str = "Brigid, Clachan's Heart";
const BACK: &str = "Brigid, Doun's Mind";
const SECOND_FRONT: &str = "Ayara, Widow of the Realm";
const SECOND_BACK: &str = "Ayara, Furnace Queen";
const FRONT_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK_RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INTO_NIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Night)],
    ),
    ..CardRules::EMPTY
};
const INTO_DAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Day)],
    ),
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name(FRONT).unwrap(), &FRONT_RULES),
        (Card::from_name(BACK).unwrap(), &BACK_RULES),
        (Card::from_name(SECOND_FRONT).unwrap(), &FRONT_RULES),
        (Card::from_name(SECOND_BACK).unwrap(), &BACK_RULES),
        (Card::from_name("Opt").unwrap(), &INTO_NIGHT),
        (Card::from_name("Unsummon").unwrap(), &INTO_DAY),
        (Card::from_name("Bear Cub").unwrap(), &FRONT_RULES),
    ])
}

fn assert_designation(game: &Game, designation: Option<DayNight>) {
    for player in [Player::P0, Player::P1] {
        assert_eq!(game.observe(player).day_night, designation);
    }
}

fn spell(g: &mut Game, name: &str) -> CardId {
    let player = g.state.active;
    let card = put(g, player, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
    card
}

fn cast_forked(g: &mut Game, id: CardId) {
    let actions = g.legal_actions();
    let (index, action) = actions
        .into_iter()
        .enumerate()
        .find(|(_, a)| matches!(a, Action::Cast { card, .. } if *card==id))
        .unwrap();
    let start = g.snapshot();
    let mut branch = g.clone();
    let actor = g.actor().unwrap();
    branch.apply_index(actor, branch.revision(), index).unwrap();
    act(g, action.clone());
    assert_eq!(branch.snapshot(), g.snapshot());
    let end = g.snapshot();
    g.restore(&start).unwrap();
    act(g, action);
    assert_eq!(end, g.snapshot());
}

#[test]
fn designation_is_public_and_night_entry_uses_the_back_without_transforming() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    assert_designation(&g, None);
    let first = spell(&mut g, FRONT);
    let first_ref = g.object_ref(first);
    assert_designation(&g, Some(DayNight::Day));
    assert_eq!(g.object_view(first).card, Card::from_name(FRONT).unwrap());
    assert!(!g.can_transform_permanent(first_ref));

    let night = put(&mut g, p, "Opt", Zone::Hand);
    cast_forked(&mut g, night);
    let life = g.state.players[p.index()].life;
    settle(&mut g);
    assert_designation(&g, Some(DayNight::Night));
    assert_eq!(g.object_ref(first), first_ref);
    assert_eq!(g.object_view(first).card, Card::from_name(BACK).unwrap());
    assert_eq!(g.state.players[p.index()].life, life + 1);

    let next = put(&mut g, p, SECOND_FRONT, Zone::Hand);
    cast(&mut g, next, None);
    assert_eq!(
        g.object_view(next).card,
        Card::from_name(SECOND_FRONT).unwrap()
    );
    settle(&mut g);
    assert_eq!(
        g.object_view(next).card,
        Card::from_name(SECOND_BACK).unwrap()
    );
    assert_eq!(g.transform_serial(g.object_ref(next)), 0);
    assert_eq!(g.state.players[p.index()].life, life + 1);
    spell(&mut g, "Unsummon");
    for (id, face) in [(first, FRONT), (next, SECOND_FRONT)] {
        assert_eq!(g.object_view(id).card, Card::from_name(face).unwrap());
    }
}

#[test]
fn an_untransformable_copy_establishes_day_and_previous_active_casts_set_each_untap() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    let single = spell(&mut g, "Bear Cub");
    assert_designation(&g, Some(DayNight::Day));
    let card = g.object_view(single).card;
    g.state.players[p.index()].spells_cast_this_turn = 0;
    g.state.players[p.other().index()].spells_cast_this_turn = 3;
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.active, p.other());
    assert_designation(&g, Some(DayNight::Night));
    assert_eq!(g.object_view(single).card, card);
    g.state.players[p.other().index()].spells_cast_this_turn = 2;
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_designation(&g, Some(DayNight::Day));
}
