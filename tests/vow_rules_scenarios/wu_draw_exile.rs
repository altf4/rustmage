use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROPHET: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithTopExilePlay(2)],
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    ..CardRules::EMPTY
};
#[test]
fn every_individual_draw_exiles_at_most_two_and_grants_both_cards_ordinary_play_costs_and_timing() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROPHET)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::GrizzlyBears, Zone::Library);
    let land = spawn(&mut g, p, Card::Forest, Zone::Library);
    let expected: Vec<_> = g.state.players[p.index()]
        .library
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    let draw = spawn(&mut g, p, Card::Divination, Zone::Hand);
    assert!(
        g.observe(p.other())
            .objects
            .iter()
            .all(|o| !expected.contains(&o.id))
    );
    cast(&mut g, draw, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.observe(p).exile_permissions.len(), 4);
    assert!(
        expected
            .iter()
            .all(|id| g.object_view(*id).zone == Zone::Exile)
    );
    for v in [p, p.other()] {
        assert!(
            expected
                .iter()
                .all(|id| g.observe(v).objects.iter().any(|o| o.id == *id))
        );
        assert!(g.observe(v).exile_permissions.iter().all(|r| r.player == p
            && r.expiry == ExilePlayExpiry::Turn(g.state.turn)
            && !r.cast_only
            && !r.without_paying_mana_cost));
    }
    g.move_object(source, Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, Action::AnnounceExile { card: spell });
    act(&mut g, Action::PlayLand { card: land });
    let stale = expected[2];
    g.move_object(stale, Zone::Graveyard);
    g.move_object(stale, Zone::Exile);
    assert!(!g.can_play_exiled_land(p, stale));
    g.state.players[p.index()].mana = [8; 6];
    let mut expired = g.clone();
    expired.state.turn += 1;
    reject(&mut expired, Action::AnnounceExile { card: spell });
    act(&mut g, Action::AnnounceExile { card: spell });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
}
#[test]
fn empty_and_short_libraries_are_replaced_without_draw_triggers_or_empty_draw_loss() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROPHET)]);
    for size in 0..=2 {
        let p = Player::P0;
        let mut g = scenario(p);
        while g.state.players[p.index()].library.len() > size {
            let id = g.top_library_card(p).unwrap();
            g.move_object(id, Zone::Hand);
        }
        let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        g.draw_many_interruptible(p, u128::MAX);
        assert_eq!(g.observe(p).exile_permissions.len(), size);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        assert!(!g.state.players[p.index()].attempted_empty_draw);
        g.move_object(source, Zone::Hand);
        g.draw_many_interruptible(p, 1);
        assert!(g.state.players[p.index()].attempted_empty_draw);
    }
}
#[test]
fn affected_player_chooses_persistent_or_one_shot_even_when_they_share_a_source() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PROPHET), (Card::GrizzlyBears, &DOUBLE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let source = g.object_ref(id);
    g.replace_next_draw_with_top_exile_play(p, source);
    let twice = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    g.draw_many_interruptible(p, 1);
    let saved = g.snapshot();
    let choice = g.observe(p.other()).draw_replacement.unwrap();
    assert_eq!(choice.exile_sources, [source]);
    assert_eq!(choice.persistent_exile_sources, [(source, 2)]);
    assert_eq!(choice.doubling_sources, [g.object_ref(twice)]);
    reject(
        &mut g,
        Action::ChoosePersistentDrawExile { source, amount: 1 },
    );
    let each = Action::ChoosePersistentDrawExile { source, amount: 2 };
    let once = Action::ChooseDrawExileReplacement { source };
    let index = g.legal_actions().iter().position(|a| a == &each).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, each.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.observe(p).exile_permissions.len(), 2);
    g.move_object(twice, Zone::Hand);
    g.draw_many_interruptible(p, 1);
    act(&mut g, once.clone());
    assert_eq!(g.observe(p).exile_permissions.len(), 3);
    g.restore(&saved).unwrap();
    let double = Action::ChooseDrawReplacement {
        source: g.object_ref(twice),
    };
    act(&mut g, double);
    act(&mut g, once);
    assert_eq!(g.observe(p).exile_permissions.len(), 3);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}
