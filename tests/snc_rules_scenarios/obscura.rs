//! A cast-trigger guard checks the actual spell mana value and the source’s exact counters.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SPIRIT: Card = Card::from_catalogue_id(5618);
const CAST_TRIGGER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastMatchingSourceCounters {
            relation: CastRelation::You,
            kind: CounterKind::Soul,
            offset: 1,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Soul,
                amount: 1,
            },
            Instruction::CreateTokens {
                token: SPIRIT,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::SourceCounterBonus {
            kind: CounterKind::Soul,
            minimum: 5,
            filter: CreatureFilter {
                relation: 0,
                other: false,
                subtype: Some("Spirit"),
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            stats: Stats {
                power: 3,
                toughness: 3,
            },
        }],
    }],
    ..CardRules::EMPTY
};

fn source_card() -> Card {
    Card::from_name("Candy Trail").unwrap()
}

fn shock(game: &mut Game, player: Player) -> CardId {
    let spell = put(game, player, "Shock", Zone::Hand);
    cast(game, spell, Some(Target::Player(player.other())));
    spell
}

fn spirit_count(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == SPIRIT)
        .count()
}

#[test]
fn two_matching_casts_can_trigger_but_only_one_still_qualifies() {
    let _rules = fixture_rules::activate(&[(source_card(), &CAST_TRIGGER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        shock(&mut game, player);
        shock(&mut game, player);
        assert_eq!(game.state.stack.len(), 4);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Soul), 1);
        assert_eq!(spirit_count(&game, player), 1);

        shock(&mut game, player);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Soul), 1);
        assert_eq!(spirit_count(&game, player), 1);
    }
}

#[test]
fn trigger_rechecks_last_counters_before_departure_and_never_uses_a_new_incarnation() {
    let _rules = fixture_rules::activate(&[(source_card(), &CAST_TRIGGER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    shock(&mut game, player);
    let before = game.snapshot();
    for counter_added in [false, true] {
        let mut branch = game.clone();
        if counter_added {
            branch.add_counter(source, CounterKind::Soul, 1);
        }
        branch.move_object(source, Zone::Exile);
        branch.move_object(source, Zone::Battlefield);
        assert_eq!(branch.counter_count(source, CounterKind::Soul), 0);
        act(&mut branch, Action::Pass);
        let mut indexed = branch.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        indexed
            .apply_index(player.other(), indexed.revision(), index)
            .unwrap();
        act(&mut branch, Action::Pass);
        assert_eq!(branch.snapshot(), indexed.snapshot());
        assert_eq!(spirit_count(&branch, player), usize::from(!counter_added));
        assert_eq!(branch.counter_count(source, CounterKind::Soul), 0);
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
    }
}

#[test]
fn a_spell_with_chosen_x_uses_its_cast_mana_value_and_enables_the_live_spirit_bonus() {
    let _rules = fixture_rules::activate(&[(source_card(), &CAST_TRIGGER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let own = spawn(&mut game, player, SPIRIT, Zone::Battlefield);
    let enemy = spawn(&mut game, player.other(), SPIRIT, Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(source, CounterKind::Soul, 4);
    assert_eq!(stats(&game, own), (2, 2));
    let variable = put(&mut game, player, "Goblin Negotiation", Zone::Hand);
    let variable_card = game.object_view(variable).card;
    let value = 5 - u32::try_from(variable_card.fixed_mana_value()).unwrap();
    assert!(value > 0);
    act(&mut game, Action::AnnounceCast { card: variable });
    act(&mut game, Action::ChooseX { value });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.stack[0].mana_value(), 5);
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.counter_count(source, CounterKind::Soul), 5);
    assert_eq!(spirit_count(&game, player), 2);
    assert_eq!(stats(&game, own), (5, 5));
    assert_eq!(stats(&game, enemy), (2, 2));
}
